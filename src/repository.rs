use std::{ops::Deref, sync::Arc};

use anyhow::Result;

use crate::{
    db::Db,
    model::{Job, JobCreateInput, JobStatus},
};

#[derive(Clone)]
pub struct Repository {
    db: Arc<Db>,
}

pub struct JobRepository {
    db: Arc<Db>,
}

impl Repository {
    pub fn new(db: Arc<Db>) -> Self {
        Self { db }
    }

    pub fn jobs(&self) -> JobRepository {
        JobRepository {
            db: self.db.clone(),
        }
    }
}

impl JobRepository {
    pub async fn get_job_by_id(&self, job_id: i32) -> Result<Option<Job>> {
        let job = sqlx::query_as!(
            Job, // your Rust struct
            r#"
                SELECT id,
                    author,
                    created_at,
                    text,
                    status AS "status!: JobStatus"
                FROM   jobs
                WHERE  id = $1
            "#,
            job_id
        )
        .fetch_optional(self.db.deref())
        .await?;

        Ok(job)
    }

    pub async fn get_next_job(&self) -> Result<Option<Job>> {
        let job = sqlx::query_as!(
            Job, // your Rust struct
            r#"
                SELECT id,
                    author,
                    created_at,
                    text,
                    status AS "status!: JobStatus"
                FROM   jobs
                WHERE  status = 'pending'
                ORDER BY created_at ASC
                LIMIT  1
            "#
        )
        .fetch_optional(self.db.deref())
        .await?;

        Ok(job)
    }

    pub async fn create_job(&self, input: JobCreateInput) -> Result<Job> {
        let job = sqlx::query_as!(
            Job, // your Rust struct
            r#"
                INSERT INTO jobs (author, text)
                VALUES ($1, $2)
                RETURNING id, author, created_at, text, status AS "status!: JobStatus"
            "#,
            input.author,
            input.text
        )
        .fetch_one(self.db.deref())
        .await?;

        Ok(job)
    }

    pub async fn update_job_status(&self, job_id: i32, status: JobStatus) -> Result<Job> {
        let job = sqlx::query_as!(
            Job, // your Rust struct
            r#"
                UPDATE jobs
                SET status = $1
                WHERE id = $2
                RETURNING id, author, created_at, text, status AS "status!: JobStatus"
            "#,
            status as JobStatus,
            job_id
        )
        .fetch_one(self.db.deref())
        .await?;

        Ok(job)
    }
}

//! Adaptadores da administração: chave, arquivo cifrado, PostgreSQL e arquivos da instância.

pub mod data_dir_files;
pub mod encrypted_archive;
pub mod encryption_key;
pub mod file_sink;
pub mod instance_lock;
pub mod pg_backup_log;
pub mod pg_snapshot;

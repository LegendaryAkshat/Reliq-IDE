//! Default embedding provider.
//!
//! The default implementation produces small, deterministic vectors derived
//! from a hash of the input text. It is dependency-free and reproducible, which
//! makes it suitable as a placeholder and for tests. Real backends implement
//! the same batch-first `EmbeddingProvider` trait.

use crate::traits::{EmbeddingProvider, Result};

/// Dimensionality of vectors produced by [`HashEmbeddingProvider`].
pub const DEFAULT_EMBEDDING_DIM: usize = 16;

/// A deterministic, hash-based embedding provider.
#[derive(Debug, Default, Clone, Copy)]
pub struct HashEmbeddingProvider {
    dim: usize,
}

impl HashEmbeddingProvider {
    /// Creates a provider producing `DEFAULT_EMBEDDING_DIM` vectors.
    #[must_use]
    pub fn new() -> Self {
        Self {
            dim: DEFAULT_EMBEDDING_DIM,
        }
    }

    /// Creates a provider producing vectors of the given dimensionality.
    #[must_use]
    pub fn with_dim(dim: usize) -> Self {
        Self { dim: dim.max(1) }
    }

    fn embed_one(&self, text: &str) -> Vec<f32> {
        use sha2::{Digest, Sha256};
        let dim = if self.dim == 0 {
            DEFAULT_EMBEDDING_DIM
        } else {
            self.dim
        };
        let mut out = Vec::with_capacity(dim);
        let mut counter: u32 = 0;
        while out.len() < dim {
            let mut hasher = Sha256::new();
            hasher.update(text.as_bytes());
            hasher.update(counter.to_le_bytes());
            let digest = hasher.finalize();
            for chunk in digest.chunks_exact(4) {
                if out.len() == dim {
                    break;
                }
                let bits = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                // Map to a stable, bounded float in [-1.0, 1.0].
                out.push((f64::from(bits) / f64::from(u32::MAX) * 2.0 - 1.0) as f32);
            }
            counter += 1;
        }
        out
    }
}

#[async_trait::async_trait]
impl EmbeddingProvider for HashEmbeddingProvider {
    async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        Ok(texts.iter().map(|t| self.embed_one(t)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn embeddings_are_deterministic_and_sized() {
        let p = HashEmbeddingProvider::new();
        let a = p.embed_batch(&["hello", "world"]).await.unwrap();
        let b = p.embed_batch(&["hello", "world"]).await.unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].len(), DEFAULT_EMBEDDING_DIM);
    }
}

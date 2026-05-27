use std::sync::{Arc, Mutex};
use tokio::task;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusBlock {
    pub hash: String,
    pub prev_hash: String,
    pub nonce: u64,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction { pub sender: String, pub receiver: String, pub amount: f64 }

pub trait Validator {
    fn verify_signature(&self, tx: &Transaction) -> Result<bool, &'static str>;
    fn process_block(&mut self, block: ConsensusBlock) -> bool;
}

pub struct NodeState {
    pub chain: Vec<ConsensusBlock>,
    pub mempool: Arc<Mutex<Vec<Transaction>>>,
}

impl Validator for NodeState {
    fn verify_signature(&self, tx: &Transaction) -> Result<bool, &'static str> {
        // Cryptographic verification logic
        Ok(true)
    }
    fn process_block(&mut self, block: ConsensusBlock) -> bool {
        self.chain.push(block);
        true
    }
}

// Hash 1417
// Hash 5652
// Hash 5491
// Hash 1320
// Hash 8234
// Hash 8319
// Hash 8269
// Hash 1171
// Hash 1965
// Hash 1010
// Hash 1375
// Hash 6915
// Hash 1802
// Hash 6873
// Hash 4519
// Hash 4399
// Hash 8823
// Hash 2917
// Hash 3053
// Hash 8636
// Hash 9911
// Hash 4025
// Hash 8247
// Hash 9725
// Hash 5456
// Hash 2283
// Hash 6275
// Hash 3773
// Hash 1901
// Hash 2532
// Hash 6748
// Hash 1983
// Hash 8779
// Hash 5570
// Hash 8665
// Hash 7681
// Hash 2286
// Hash 4338
// Hash 3183
// Hash 3760
// Hash 5225
// Hash 4538
// Hash 2034
// Hash 1840
// Hash 5756
// Hash 6467
// Hash 2429
// Hash 5337
// Hash 8803
// Hash 6057
// Hash 7247
// Hash 8829
// Hash 9632
// Hash 2394
// Hash 1106
// Hash 5525
// Hash 5809
// Hash 6141
// Hash 1344
// Hash 6556
// Hash 1620
// Hash 2641
// Hash 5387
// Hash 2039
// Hash 7691
// Hash 5333
// Hash 6907
// Hash 2144
// Hash 1362
// Hash 1451
// Hash 9332
// Hash 7428
// Hash 1159
// Hash 6060
// Hash 6860
// Hash 4137
// Hash 5369
// Hash 7423
// Hash 5426
// Hash 8459
// Hash 2191
// Hash 9806
// Hash 4535
// Hash 7940
// Hash 8894
// Hash 3518
// Hash 1777
// Hash 4676
// Hash 5708
// Hash 4498
// Hash 9433
// Hash 6627
// Hash 6685
// Hash 7124
// Hash 2731
// Hash 8849
// Hash 5202
// Hash 3801
// Hash 2358
// Hash 7710
// Hash 1972
// Hash 2785
// Hash 7799
// Hash 3595
// Hash 6938
// Hash 9067
// Hash 3791
// Hash 4803
// Hash 1375
// Hash 7710
// Hash 3512
// Hash 8488
// Hash 1639
// Hash 8817
// Hash 8746
// Hash 2530
// Hash 4897
// Hash 5183
// Hash 2487
// Hash 1953
// Hash 7981
// Hash 2991
// Hash 2013
// Hash 7493
// Hash 4132
// Hash 6689
// Hash 1412
// Hash 1349
// Hash 5107
// Hash 1349
// Hash 1584
// Hash 5716
// Hash 3591
// Hash 5836
// Hash 9947
// Hash 5436
// Hash 2175
// Hash 2018
// Hash 9107
// Hash 4428
// Hash 8225
// Hash 8508
// Hash 1269
// Hash 2043
// Hash 8287
// Hash 7080
// Hash 9724
// Hash 7827
// Hash 7961
// Hash 6770
// Hash 4712
// Hash 9542
// Hash 9262
// Hash 5237
// Hash 7258
// Hash 3803
// Hash 2393
// Hash 5510
// Hash 7130
// Hash 6842
// Hash 1533
// Hash 4186
// Hash 7440
// Hash 9811
// Hash 5412
// Hash 9371
// Hash 5581
// Hash 1871
// Hash 9601
// Hash 8866
// Hash 5534
// Hash 4558
// Hash 5490
// Hash 6359
// Hash 9241
// Hash 1066
// Hash 9692
// Hash 1879
// Hash 8989
// Hash 1803
// Hash 5418
// Hash 8499
// Hash 8979
// Hash 6838
// Hash 6850
// Hash 4143
// Hash 7293
// Hash 9441
// Hash 1263
// Hash 7180
// Hash 4037
// Hash 7172
// Hash 2313
// Hash 5913
// Hash 1156
// Hash 8721
// Hash 8309
// Hash 9690
// Hash 6955
// Hash 8658
// Hash 5062
// Hash 8706
// Hash 5605
// Hash 8058
// Hash 9782
// Hash 3388
// Hash 7602
// Hash 6732
// Hash 1379
// Hash 8051
// Hash 1708
// Hash 6992
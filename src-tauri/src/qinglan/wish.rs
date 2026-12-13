use super::*;

/// The disposition is stable across a lifetime. A fulfilled vow leads to a different interest.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wish {
    pub temperament: String,
    pub goal: String,
    pub progress: u8,
    pub limit: u8,
    pub fulfilled: u32,
    pub route: usize,
}
impl Wish {
    pub(super) fn init(&mut self, seed: u32, id: u32, star: bool, nature: &str) {
        if !self.goal.is_empty() {
            return;
        }
        let n = roll(seed, u64::from(id) + 844);
        self.temperament = if star {
            ["果敢", "博学", "热忱", "沉稳"][(n % 4) as usize].into()
        } else {
            nature.into()
        };
        if star {
            self.route = (n as usize / 4 + self.fulfilled as usize) % 5;
            self.goal = [
                "护送商队过冬",
                "守住白塔结界",
                "找回迷宫旅人",
                "让花都重开庆典",
                "平息苔原兽患",
            ][self.route]
                .into();
            self.limit = if self.temperament == "沉稳" { 2 } else { 1 };
        } else {
            let start = match nature {
                "重诺" => 0,
                "勤修" => 1,
                "好游" => 2,
                _ => 3,
            };
            self.route = (start + self.fulfilled as usize) % 4;
            self.goal = [
                "引水护住灵田",
                "在经阁读完心法",
                "采药送到药庐",
                "为同门炼丹",
            ][self.route]
                .into();
            self.limit = [3, 8, 4, 3][self.route]
        }
    }
    pub(super) fn record(
        &mut self,
        seed: u32,
        id: u32,
        star: bool,
        nature: &str,
    ) -> Option<String> {
        self.progress += 1;
        if self.progress < self.limit {
            return None;
        }
        let prev = std::mem::take(&mut self.goal);
        self.fulfilled += 1;
        self.progress = 0;
        self.init(seed, id, star, nature);
        Some(format!("如愿{}。下一愿是{}。", prev, self.goal))
    }
}
impl Qinglan {
    pub fn aspirations(&mut self) {
        let star = self.guild.is_some();
        for d in &mut self.disciples {
            d.life
                .wish
                .init(self.land.seed, d.life.uid, star, &d.life.nature)
        }
    }
}
#[test]
fn aspirations_survive_and_change() {
    for star in [false, true] {
        let mut w = crate::Save::new_campaign(61, star);
        for _ in 0..3000 {
            w.advance()
        }
        assert!(w
            .state
            .regions
            .iter()
            .flat_map(|r| &r.disciples)
            .any(|d| d.life.wish.fulfilled > 0));
        assert_eq!(
            crate::store::decode(&serde_json::to_string(&w).unwrap(), 61).unwrap(),
            w
        )
    }
}

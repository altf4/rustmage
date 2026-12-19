use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Cori-Steel Cutter", "Kin-Tree Nurturer"]).start(audit);
        t.resolve("Cori-Steel Cutter");
        t.resolve("Kin-Tree Nurturer");
        t.pick(|a| matches!(a, Action::ChooseCreatedToken { .. }));
        t.pass();
        t.pass();
        t.first(K::Endure);
    }
    {
        const COPY: CardRules =
            on_creature(&[Instruction::CreateHastyCopyWithSagaLore { maximum: 3 }]);
        let mut t = Deal::new(&["Opt", "Summon: Anima"])
            .rules("Opt", &COPY)
            .start(audit);
        t.resolve("Summon: Anima");
        t.pass();
        t.cast("Opt", Some(t.target("Summon: Anima")));
        t.pass();
        t.first(K::CopiedSagaLore);
    }
    {
        const BODY: CardRules = opener(4, 4);
        let mut t = Deal::new(&["Short Bow", "Unexpected Request"])
            .other(&["Hill Giant"])
            .rules("Hill Giant", &BODY)
            .start(audit);
        t.resolve("Short Bow");
        t.cast("Unexpected Request", Some(t.target("Hill Giant")));
        t.pass();
        t.pick(|a| matches!(a, Action::ChooseEquipmentAttachment { equipment: Some(_) }));
    }
    {
        let mut t = Deal::new(&[
            "Doubling Season",
            "Doubling Season",
            "Bear Cub",
            "Royal Treatment",
        ])
        .start(audit);
        t.resolve("Doubling Season");
        t.resolve("Doubling Season");
        t.resolve("Bear Cub");
        t.cast("Royal Treatment", Some(t.target("Bear Cub")));
        t.pass();
        t.first(K::Replacement);
        t.first(K::Role);
    }
    {
        let mut t = Deal::new(&["Secret Door"]).start(audit);
        t.resolve("Secret Door");
        for visit in 0..2 {
            t.announce_ability("Secret Door", 0);
            t.finish_payment();
            t.pass();
            if visit == 0 {
                t.act(Action::ChooseDungeon {
                    dungeon: named("Lost Mine of Phandelver"),
                });
                t.pass();
                t.first(K::EffectLibrary);
            } else {
                t.first(K::DungeonRoom);
            }
        }
    }
}

use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SWEEP: CardRules = spell(&[Instruction::SacrificeCreaturesExceptUpTo {
        players: PlayerSet::Opponent,
        maximum: 2,
    }]);
    const BEAR: CardRules = opener(2, 2);
    for keep in 0..=2 {
        let mut t = Deal::new(&["Opt"])
            .other(&["Bear Cub", "Grizzly Bears"])
            .rules("Bear Cub", &BEAR)
            .rules("Grizzly Bears", &BEAR)
            .rules("Opt", &SWEEP)
            .start(audit);
        t.resolve("Opt");
        let bears = ["Bear Cub", "Grizzly Bears"].map(|name| t.id(name));
        assert_eq!(t.kind(), K::EffectChoice);
        assert_eq!(t.game().actor(), Some(P1));
        for &id in &bears[..keep] {
            let object = t.game().object_ref(id);
            t.act(Action::ChooseEffectObject { object });
        }
        if keep < 2 {
            t.act(Action::FinishEffectChoice);
        }
        assert_eq!(t.kind(), K::Priority);
        for (i, &id) in bears.iter().enumerate() {
            assert_eq!(
                t.game().object_view(id).zone,
                if i < keep {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

use super::*;

const UNFILTERED: SacrificeFilter = SacrificeFilter {
    artifact_enchantment_or_token: false,
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    subtype: None,
};

pub(super) fn exercise(audit: &mut Audit) {
    {
        const WATCH: CardRules = spell(&[
            Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(4)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::KeepGraveyardCardsThenExileOthers,
                players: PlayerSet::Opponent,
                filter: UNFILTERED,
                amount: 2,
                optional_skip: None,
            },
        ]);
        let mut t = Deal::new(&["Opt"])
            .other_top(&["Forest", "Island", "Swamp", "Mountain"])
            .rules("Opt", &WATCH)
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.game().actor(), Some(P1));
        let choices = t.game().observe(P0).effect_choice.unwrap().candidates;
        assert_eq!(choices.len(), 4);
        for object in &choices[..2] {
            assert_eq!(t.kind(), K::EffectChoice);
            t.act(Action::ChooseEffectObject { object: *object });
        }
        for object in &choices[..2] {
            assert_eq!(t.game().object_view(object.card).zone, Zone::Graveyard);
        }
        for object in &choices[2..] {
            assert_eq!(t.game().object_view(object.card).zone, Zone::Exile);
        }
    }

    {
        const CREATURE: CardRules = opener(2, 2);
        const RICHES: CardRules = spell(&[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ChooseCreatureForOpponentToControl,
            players: PlayerSet::Opponent,
            filter: UNFILTERED,
            amount: 1,
            optional_skip: None,
        }]);
        let mut t = Deal::new(&["Opt"])
            .other(&["Bear Cub", "Grizzly Bears"])
            .rules("Opt", &RICHES)
            .rules("Bear Cub", &CREATURE)
            .rules("Grizzly Bears", &CREATURE)
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.game().actor(), Some(P1));
        let choices = t.game().observe(P0).effect_choice.unwrap().candidates;
        assert_eq!(choices.len(), 2);
        let object = choices[0];
        t.act(Action::ChooseEffectObject { object });
        assert_eq!(t.game().object_view(object.card).controller, P0);
        assert_eq!(t.game().object_view(choices[1].card).controller, P1);
    }

    {
        const LAY_BARE: CardRules = CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                    opponent_only: true,
                })),
                &[Instruction::RevealTargetHandDiscardNonlegendaryNonland],
            ),
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Opt"])
            .other(&["Nicol Bolas, God-Pharaoh", "Bear Cub"])
            .rules("Opt", &LAY_BARE)
            .start(audit);
        t.cast("Opt", Some(Target::Player(P1)));
        t.pass();
        assert_eq!(t.kind(), K::HandCardChoice);
        let valid = t.id("Bear Cub");
        let object = t.game().object_ref(valid);
        assert_eq!(
            t.game().observe(P0).hand_choice.unwrap().candidates,
            [object]
        );
        t.act(Action::ChooseHandCard {
            object: Some(object),
        });
        assert_eq!(t.game().object_view(valid).zone, Zone::Graveyard);
    }
}

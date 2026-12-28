use super::*;

const ADD: ReplacementSpec = ReplacementSpec::AdditionalPlayerCounterOfEachKind;

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, ADD)],
    }],
    extras: &CardExtras {
        replacement_effects: &[ADD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SEED: CardRules = spell(&[
    Instruction::PutPlayerCountersScaled {
        players: PlayerSet::Controller,
        kind: PlayerCounterKind::Energy,
        amount: AmountValue::Fixed(1),
    },
    Instruction::PutPlayerCountersScaled {
        players: PlayerSet::Controller,
        kind: PlayerCounterKind::Experience,
        amount: AmountValue::Fixed(1),
    },
]);

const ADD_EACH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::AddOneOfEachCounterKind],
    ),
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&[
        "Opt",
        "Grizzly Bears",
        "Vorinclex, Monstrous Raider",
        "Consider",
    ])
    .rules("Opt", &SEED)
    .rules("Grizzly Bears", &PROVIDER)
    .rules("Consider", &ADD_EACH)
    .start(audit);
    t.resolve("Opt");
    t.resolve("Grizzly Bears");
    t.resolve("Vorinclex, Monstrous Raider");
    t.cast("Consider", Some(Target::Player(P0)));
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    let view = t.game().observe(P0).replacement_choice.unwrap();
    let counters = view.player_counters.unwrap().simultaneous.unwrap();
    assert_eq!(
        (counters.energy, counters.experience, counters.poison),
        (1, 1, 0)
    );
    let snake = t.game().object_ref(t.id("Grizzly Bears"));
    t.act(Action::ChooseReplacement {
        source: snake,
        ability: 0,
    });
    assert_eq!(t.kind(), K::Priority);
    let recipient = &t.game().state.players[P0.index()];
    assert_eq!(recipient.player_counter(PlayerCounterKind::Energy), 5);
    assert_eq!(recipient.player_counter(PlayerCounterKind::Experience), 5);
}

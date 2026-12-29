const MILL_AND_EXILE: &[Instruction] = &[
    Instruction::mill(PlayerSet::Controller, 3),
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileGraveyard,
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            kinds: 1 | 32,
            ..SacrificeFilter::ANY
        },
        amount: AmountValue::Fixed(1),
        optional_skip: Some(1),
    },
    Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
];
const ZOMBIES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Zombie"),
    basic: false,
    other: false,
    cards_only: false,
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: MILL_AND_EXILE,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: MILL_AND_EXILE,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GainLife(PlayerSet::Controller, ZOMBIES),
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Controller,
                    operation: LibraryArrangement::Scry,
                    amount: ZOMBIES,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

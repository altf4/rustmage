const MILL_AND_EXILE: &[Instruction] = &[
    Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileGraveyard,
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            kinds: 1 | 32,
            keywords: Keywords::NONE,
            nonland: false,
            source_only: false,
            other: false,
            tokens: None,
            subtype: None,
            artifact_enchantment_or_token: false,
        },
        amount: 1,
        optional_skip: Some(1),
    },
    Instruction::CreateTokens {
        token: Card::from_catalogue_id(5258),
        amount: 1,
        tapped: false,
    },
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
                Instruction::GainLifeScaled(PlayerSet::Controller, ZOMBIES),
                Instruction::ScryScaled(ZOMBIES),
            ],
        },
    ],
    ..CardRules::EMPTY
};

const GRAVE_CARDS: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const CAST_CHAPTER: &[Instruction] = &[
    Instruction::RememberSourceLinkedExiles,
    Instruction::GrantExiledResultAnyColorCastTo(PlayerSet::Controller),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(4)),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileOnePerGraveyardLinked { kinds: 1 | 64 },
                    players: PlayerSet::Controller,
                    filter: GRAVE_CARDS,
                    amount: 0,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: CAST_CHAPTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: CAST_CHAPTER,
        },
    ],
    ..CardRules::EMPTY
};

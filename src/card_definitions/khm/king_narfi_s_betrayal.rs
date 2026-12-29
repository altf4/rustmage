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
                Instruction::mill(PlayerSet::Each, 4),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileOnePerGraveyardLinked {
                        kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(0),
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

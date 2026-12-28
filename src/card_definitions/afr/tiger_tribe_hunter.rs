pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter::OTHER_CREATURE,
                    players: PlayerSet::Controller,
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::ReflexiveSacrificedPower { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Creature),
            program: &[Instruction::DamageScaled(
                AmountValue::ReflexiveSacrificedPower,
            )],
        },
    ],

    ..CardRules::EMPTY
};

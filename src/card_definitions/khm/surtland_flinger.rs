pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: true,
                        tokens: None,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::ReflexiveSacrificedPowerWithSubtypeBonus {
                    ability: 1,
                    subtype: "Giant",
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::DamageScaled(
                AmountValue::ReflexiveSacrificedPower,
            )],
        },
    ],
    ..CardRules::EMPTY
};

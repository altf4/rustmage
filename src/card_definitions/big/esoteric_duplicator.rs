// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::ARTIFACT,
                own_turn: false,
            },
            &[
                Instruction::MayPayMana {
                    cost: generic(2),
                    skip: 1,
                },
                Instruction::ScheduleSacrificedArtifactCopy { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::CreateCapturedArtifactCopy],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

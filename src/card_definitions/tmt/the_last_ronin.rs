// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Destroy,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::MillThenReflexive {
                amount: 4,
                ability: 3,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::DelayCreatureAttacksAlone { ability: 4 }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedCreatureAttacksAlone,
            &[
                Instruction::put_counters(Subject::Entering, CounterKind::PlusOne, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::TRAMPLE
                        .union(Keywords::LIFELINK)
                        .union(Keywords::INDESTRUCTIBLE),
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};

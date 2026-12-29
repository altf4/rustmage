// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::lose_life(1),
                Instruction::ensure_army(Card::from_catalogue_id(11159)),
                Instruction::amass(&["Zombie"], 1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureAttacksMatching {
                filter: CreatureFilter {
                    subtype: Some("Zombie"),
                    tokens: Some(true),
                    ..CreatureFilter::YOURS
                },
                power_min: 6,
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::LIFELINK,
            }],
        ),
    ],
    ..CardRules::EMPTY
};

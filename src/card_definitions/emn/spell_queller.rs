// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::SpellCharacteristics {
                colors: 0,
                min_mana: 0,
                max_mana: 4,
            }),
            program: &[Instruction::EXILE_LINKED],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::CastLinkedExileFreeByOwner],
        ),
    ],
    ..CardRules::EMPTY
};

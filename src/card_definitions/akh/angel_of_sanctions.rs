// Direct typed rules from frozen Oracle and the pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[
            Instruction::may(1),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 5,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        ..rustmage_card_types::engine::embalm::TEMPLATE
    }],
    ..CardRules::EMPTY
};

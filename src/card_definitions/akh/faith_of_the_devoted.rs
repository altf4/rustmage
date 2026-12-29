// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::lose_and_gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};

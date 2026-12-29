pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::CreaturePowerEqualsToughness),
        &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};

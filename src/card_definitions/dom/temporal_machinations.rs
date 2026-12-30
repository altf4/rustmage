// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlsEachPermanentType(ARTIFACT_KIND)),
                minimum: 1,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};

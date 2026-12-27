// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ReturnToHand,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlsEachPermanentType(16)),
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(0)),
        }),
        &[
            Instruction::Exile,
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::TargetCreaturePower),
        ],
    ),
    ..CardRules::EMPTY
};

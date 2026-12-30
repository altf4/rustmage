// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::SacrificedToughness),
        ],
    ),
    ..CardRules::EMPTY
};

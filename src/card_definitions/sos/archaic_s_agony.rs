// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::DamageForExcess(AmountValue::ColorsSpent),
            Instruction::exile_for_play(AmountValue::ExcessDamage, ExileWindow::ThroughNextTurn),
        ],
    ),
    ..CardRules::EMPTY
};

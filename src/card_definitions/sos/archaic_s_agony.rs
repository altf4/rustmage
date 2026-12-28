// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::DamageForExcess(AmountValue::ColorsSpent),
            Instruction::ExileTopPlay {
                player: PlayerSet::Controller,
                amount: AmountValue::ExcessDamage,
                next_turn: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};

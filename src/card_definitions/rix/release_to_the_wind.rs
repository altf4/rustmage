// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::ExileTargetsFreeCastForOwnersWhileExiled],
    ),
    ..CardRules::EMPTY
};

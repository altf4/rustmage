// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

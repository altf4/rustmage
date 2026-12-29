// Direct typed Oracle behavior; full XMage source pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(4 | 8)),
        &[Instruction::GrantGraveyardCast(
            GraveyardCastKind::Flashback,
        )],
    ),
    ..CardRules::EMPTY
};

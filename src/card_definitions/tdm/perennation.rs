// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[Instruction::ReturnToBattlefieldWithCounters(&[
            (CounterKind::Hexproof, 1),
            (CounterKind::Indestructible, 1),
        ])],
    ),

    ..CardRules::EMPTY
};

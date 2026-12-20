pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::Damage(2),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10475)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

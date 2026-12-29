pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::EXILE],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16545)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

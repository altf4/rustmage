pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4175)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

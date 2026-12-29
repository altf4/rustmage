pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::SetCreatureForm {
            types: &["Serpent"],
            colors: colors::BLUE,
            base: AmountValue::Fixed(4),
        }],
    ),
    activated: &[ActivatedAbility::cycling(generic(1))],
    ..CardRules::EMPTY
};

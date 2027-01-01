pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateSizedToken {
            token: Card::from_catalogue_id(19316),
            size: AmountValue::GreatestCreatureToughness,
        }],
    ),
    ..CardRules::EMPTY
};

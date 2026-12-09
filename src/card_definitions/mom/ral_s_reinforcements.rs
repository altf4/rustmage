// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(6071),
            amount: 2,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

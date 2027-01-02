pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::ExileNonlandFromRevealedHandOrGraveyard,
            Instruction::GrantExiled(ExileGrant {
                payment: ExilePayment::AnyColor,
                ..ExileGrant::cast(ExileWindow::WhileExiled)
            }),
        ],
    ),
    ..CardRules::EMPTY
};

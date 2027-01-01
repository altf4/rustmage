pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ExileTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(15989)),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

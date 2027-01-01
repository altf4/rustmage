pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::ExileTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(19573)),
        ],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

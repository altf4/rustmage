pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::create_tokens(Card::from_catalogue_id(5241), 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

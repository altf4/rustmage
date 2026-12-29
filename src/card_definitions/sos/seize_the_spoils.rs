pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::create_tokens(Card(5302), 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

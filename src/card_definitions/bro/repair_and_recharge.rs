pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(112)),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::create_tapped_tokens(Card(6972), 1),
        ],
    ),

    ..CardRules::EMPTY
};

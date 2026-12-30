// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::create_tokens(Card(5612), 1),
        ],
    ),
    ..CardRules::EMPTY
};

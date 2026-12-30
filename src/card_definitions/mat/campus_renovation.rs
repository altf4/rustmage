pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::in_your_graveyard(ARTIFACT_KIND | ENCHANTMENT_KIND),
        ),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::exile_and_play_through_next_turn(2),
        ],
    ),
    ..CardRules::EMPTY
};

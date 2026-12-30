pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            predicate: &TargetPredicate::Colors(colors::WHITE | colors::BLACK | colors::RED),
        }),
        program: &[
            Instruction::ExileAndCopyGraveyardCardRememberEntrants(&CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            }),
            Instruction::GrantRememberedCreaturesUntilNextTurn(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};

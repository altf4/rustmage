// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywordsUntilNextTurn(Keywords::HASTE),
        ],
    ),
    ..CardRules::EMPTY
};

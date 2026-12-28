// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywordsUntilNextTurn(Keywords::HASTE),
        ],
    ),
    ..CardRules::EMPTY
};

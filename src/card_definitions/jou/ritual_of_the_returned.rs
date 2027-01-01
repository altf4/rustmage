pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            // Only the sized Zombie recipe is created. Measure the card in its graveyard.
            Instruction::CaptureGraveyardCreatureCopyAndSizedToken {
                exceptions: CopyExceptions::NONE,
                sized_token: Card::from_catalogue_id(18020),
            },
            Instruction::EXILE,
            Instruction::CreateRememberedCopyAtIndex(1),
        ],
    ),
    ..CardRules::EMPTY
};

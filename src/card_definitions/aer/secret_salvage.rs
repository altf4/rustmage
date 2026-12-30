// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        &[Instruction::ExileGraveTargetAndSearchOwnLibraryForSameName],
    ),
    ..CardRules::EMPTY
};

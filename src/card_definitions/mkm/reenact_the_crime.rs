// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::GRAVEYARD
            }),
            predicate: &TargetPredicate::EnteredGraveyardThisTurn,
        }),
        &[Instruction::ExileTargetCopyCastFree],
    ),
    ..CardRules::EMPTY
};

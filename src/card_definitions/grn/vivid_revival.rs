// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            3,
            TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(0)),
                },
                predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(1)),
            },
        ),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

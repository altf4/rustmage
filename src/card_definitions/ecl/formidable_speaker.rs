// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_discard(1, 1),
        Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::Creature, 1)),
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Object(ObjectTarget {
            other: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};

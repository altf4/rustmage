// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::SearchDifferentNames(SearchSpec {
            filter: SearchFilter::Land,
            maximum: 5,
            destination: SearchDestination::LinkedExile,
            tapped: false,
            reveal: false,
        })]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::RandomLinkedExileToBattlefield],
        ),
    ],
    ..CardRules::EMPTY
};

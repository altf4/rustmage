// Direct typed behavior from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::search(SearchSpec {
                filter: SearchFilter::Artifact,
                maximum: 1,
                destination: SearchDestination::LinkedExile,
                tapped: false,
                reveal: true,
            }),
        ]),
        TriggeredAbility::dies(&[Instruction::may(1), Instruction::ReturnLinkedExileToHand]),
    ],
    ..CardRules::EMPTY
};

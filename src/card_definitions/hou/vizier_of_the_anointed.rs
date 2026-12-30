pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::search(SearchSpec {
                filter: SearchFilter::EmbalmOrEternalizeCreature,
                maximum: 1,
                destination: SearchDestination::Graveyard,
                tapped: false,
                reveal: false,
            }),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::ActivatedEmbalmOrEternalize,
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};

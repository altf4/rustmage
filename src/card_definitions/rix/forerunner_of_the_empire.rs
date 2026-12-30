pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may(1),
            Instruction::search(SearchSpec {
                filter: SearchFilter::Subtype("Dinosaur"),
                maximum: 1,
                destination: SearchDestination::Top,
                tapped: false,
                reveal: true,
            }),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Dinosaur"])),
            &[
                Instruction::may(1),
                Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(1)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

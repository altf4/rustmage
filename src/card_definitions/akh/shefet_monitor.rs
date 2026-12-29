// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        3,
        &[ChoiceColor::Green],
    ))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[
            Instruction::may(1),
            Instruction::search(SearchSpec {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::BasicLand,
                    SearchFilter::Subtype("Desert"),
                ]),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: true,
            }),
        ],
    )],
    ..CardRules::EMPTY
};

const FORESTS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Forest"),
        ..CountFilter::controlled(LAND_KIND)
    }),
    1,
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(FORESTS)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::AllOf(&[SearchFilter::Land, SearchFilter::Subtype("Forest")]),
            maximum: 2,
            destination: SearchDestination::BattlefieldThenHand { battlefield: 1 },
            tapped: true,
            reveal: true,
        })],
    )],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Green],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

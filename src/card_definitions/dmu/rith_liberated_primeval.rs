const WARD_TWO: &[Instruction] = &[Instruction::counter_unless_pay::<2>(
    CounterSubject::Related,
)];
const WARD_DRAGON_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ControlledPermanentWard {
        filter: ControlledPermanentFilter {
            subtype: Some("Dragon"),
            ..ControlledPermanentFilter::ANY
        },
        other: true,
        ability: 1,
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: WARD_DRAGON_GROUP,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Ward, WARD_TWO),
        TriggeredAbility::untargeted(TriggerCondition::Granted(&TriggerCondition::Ward), WARD_TWO),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::OpponentPermanentDealtExcessDamageThisTurn,
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::create_tokens(Card(5293), 1)],
        ),
    ],
    ..CardRules::EMPTY
};

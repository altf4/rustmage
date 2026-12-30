// Complete Oracle and pinned XMage: live controller life scales both stats.
const MODIFIER: ScalingModifier = ScalingModifier::source(StatValue::ControllerLife, -1, -1);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(MODIFIER)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 2,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::crew::<2>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 13,
            toughness: 13,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

// Direct typed rules from the pinned Oracle and XMage sources.
const ARTIFACTS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    1,
    1,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ARTIFACTS)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    ..CardRules::EMPTY
};

// Oracle and pinned XMage reviewed.
const NAMES: StatValue = StatValue::DistinctNames(CountFilter::controlled(LAND_KIND));
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControlledEntryUntapped(2)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: NAMES,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Planet")]),
            1,
        ),
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::Blue; 2]))
        },
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};

// Static defender relation and successful-entry artifact counters use exact result witnesses.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::OpponentPlayerAttackerKeywords(
        Keywords::TRAMPLE,
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        &[
            Instruction::CaptureEntryResult,
            Instruction::PutHandFiltered {
                filter: SearchFilter::AnyOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Subtype("Vehicle"),
                ]),
                skip: 0,
            },
            Instruction::PutEntryResultCountersIfKinds {
                kinds: ARTIFACT_KIND,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
        ],
    )],
    ..CardRules::EMPTY
};

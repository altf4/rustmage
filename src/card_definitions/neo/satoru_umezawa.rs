const NINJUTSU: ActivatedAbility = ActivatedAbility::ninjutsu(ManaCost::with_symbols(
    2,
    &[ChoiceColor::Blue, ChoiceColor::Black],
));
const GRANTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::HandCreatureActivation(0)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[NINJUTSU],
    static_groups: GRANTS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::NinjutsuActivated),
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    )],
    ..CardRules::EMPTY
};

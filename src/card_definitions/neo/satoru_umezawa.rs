const NINJUTSU: ActivatedAbility = ActivatedAbility::ninjutsu(ManaCost {
    generic: 2,
    colored: [0, 1, 1, 0, 0, 0],
});
const GRANTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::HandCreatureActivation(0)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[NINJUTSU],
    static_groups: GRANTS,
    extras: &CardExtras {
        static_ability_groups: GRANTS,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::NinjutsuActivated),
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 3,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Any,
            optional: false,
            reveal: false,
            remainder: LibraryRemainder::BottomAny,
        })],
    }],
    ..CardRules::EMPTY
};

const DWARF: Card = Card::from_catalogue_id(10642);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtypeCount {
        subtype: "Mountain",
        minimum: 3,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(DWARF, 1)],
    }],
    ..CardRules::EMPTY
};

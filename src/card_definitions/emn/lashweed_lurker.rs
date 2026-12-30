pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Emerge(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Green, ChoiceColor::Blue],
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::NONLAND_PERMANENT),
        program: &[
            Instruction::may(1),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
        ],
    }],
    ..CardRules::EMPTY
};

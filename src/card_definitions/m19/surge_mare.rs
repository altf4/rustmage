pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(
            1 << ChoiceColor::Green.index(),
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DAMAGE_TO_OPPONENT,
        &[
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        &[Instruction::grow(Subject::Source, 2, -2)],
    )],
    ..CardRules::EMPTY
};

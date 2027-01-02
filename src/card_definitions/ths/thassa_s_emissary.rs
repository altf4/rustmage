pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19839),
            ManaCost::with_symbols(5, &[ChoiceColor::Blue]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

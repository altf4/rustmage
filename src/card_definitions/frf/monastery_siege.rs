pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AtStep {
            step: TriggerStep::Draw,
            relation: CastRelation::You,
        },
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::EntryMode(1),
            StaticAbilityFragment::OpponentSpellTargetingControllerOrPermanentTax(2),
        ],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Khans", "Dragons"])),
        entry_mode_triggers: &[(0, 0)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

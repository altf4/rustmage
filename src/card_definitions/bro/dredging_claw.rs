pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureEntersFromYourGraveyard,
        &[
            Instruction::may(1),
            Instruction::AttachSourceTo(AttachmentRecipient::Entering),
        ],
    )],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Black],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
        ],
    }],
    ..CardRules::EMPTY
};

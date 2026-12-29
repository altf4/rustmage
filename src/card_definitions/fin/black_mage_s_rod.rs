pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::JobSelect { token: Card(5328) }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            }),
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Wizard"),
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};

const TARGETED: TriggerCondition = TriggerCondition::SelfTargeted {
    relation: CastRelation::Any,
    spells_only: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(TARGETED, &[Instruction::SacrificeSource]),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TARGETED),
            &[Instruction::SacrificeSource],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(4, 4),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19476),
            ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

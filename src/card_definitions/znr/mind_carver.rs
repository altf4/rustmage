const GRAVEYARD_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 2,
        toughness: 1,
    },
    keywords: Keywords::NONE,
};
const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
    minimum: 8,
};
const ATTACHMENT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 0),
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: THRESHOLD,
            bonus: GRAVEYARD_BONUS,
        },
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: ATTACHMENT,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Black],
    ))],
    ..CardRules::EMPTY
};

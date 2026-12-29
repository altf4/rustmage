// Direct typed behavior from the complete pinned Oracle and XMage sources.
const EQUIPPED: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 1),
        StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(2),
        },
        &[Instruction::CreateTokensThenMayAttachSource {
            token: Card(5486),
            amount: 1,
        }],
    )],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Red],
    ))],
    static_groups: EQUIPPED,
    ..CardRules::EMPTY
};

const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Attached,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 2,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 16))),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::AttachedCreatureHasGreatestPower,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

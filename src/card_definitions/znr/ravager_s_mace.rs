const PARTY: ScalingModifier = ScalingModifier::attached_creature(StatValue::PartySize, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(PARTY),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Black, ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};

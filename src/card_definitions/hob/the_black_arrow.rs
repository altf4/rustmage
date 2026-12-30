// Full Oracle/XMage: actual damage qualification survives replacement choices.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[
            Instruction::Damage {
                amount: AmountValue::Fixed(1),
                mode: DamageMode::Record(DamageRecord::PermanentSubtype("Dragon")),
            },
            Instruction::DestroyDamagedPermanents,
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
        ],
    }],
    ..CardRules::EMPTY
};

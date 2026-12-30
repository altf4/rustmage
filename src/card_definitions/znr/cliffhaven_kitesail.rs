const TARGET: TargetPlan = one(TargetRule::YOUR_CREATURE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TARGET,
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(2)),
            TARGET,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING)],
    }],
    ..CardRules::EMPTY
};

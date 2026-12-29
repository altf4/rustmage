const OWN_CREATURE: TargetPlan = one(TargetRule::YOUR_CREATURE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: OWN_CREATURE,
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            OWN_CREATURE,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
    }],
    ..CardRules::EMPTY
};

const BONUS: Stats = Stats {
    power: 2,
    toughness: 0,
};
const CONTROLLED_CREATURE: TargetPlan = one(TargetRule::YOUR_CREATURE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: CONTROLLED_CREATURE,
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(2)),
            CONTROLLED_CREATURE,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    ..CardRules::EMPTY
};

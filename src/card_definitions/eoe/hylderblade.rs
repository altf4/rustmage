const EQUIP_TARGET: TargetPlan = one(TargetRule::YOUR_CREATURE);
const BONUS: Stats = Stats {
    power: 3,
    toughness: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::VoidActive,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: EQUIP_TARGET,
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(4)),
            EQUIP_TARGET,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    ..CardRules::EMPTY
};

const LAND_TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    activated: &[
        LAND_TAP,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..LAND_TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..LAND_TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ClearAttachedLandSubtypes,
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentManaActivation(0),
            StaticAbilityFragment::AttachmentManaActivation(1),
        ],
    }],
    ..CardRules::EMPTY
};

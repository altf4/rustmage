const DOUBLE_GREEN: Mana = [0, 0, 0, 0, 2, 0];
const LAND_AURA: LandAuraSpec = LandAuraSpec {
    land_type: BasicLandType::Forest,
    mana: DOUBLE_GREEN,
    activation: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            ..DepartureRule::CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceAsLandAura(&LAND_AURA)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(9302),
            1,
        )],
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const DOUBLE_GREEN: Mana = [0, 0, 0, 0, 2, 0];
const LAND_AURA: LandAuraSpec = LandAuraSpec {
    land_type: BasicLandType::Forest,
    mana: DOUBLE_GREEN,
    activation: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::ReturnSourceAsLandAura(&LAND_AURA)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(9302),
            1,
        )],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

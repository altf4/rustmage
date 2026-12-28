const OPPOSING_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(OPPOSING_CREATURE)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 1,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::DepartureOwner,
                amount: AmountValue::DeathEventPower,
            },
            Instruction::GrantExiledResultAnyTypeCastWhileExiled,
        ],
    }],
    ..CardRules::EMPTY
};

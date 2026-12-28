const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Attached,
            combat_only: false,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::DamagedPlayerPermanent { kinds: 1 }),
        program: &[Instruction::ReturnToHand],
    }],

    ..CardRules::EMPTY
};

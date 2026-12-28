use crate::engine::Zone;
const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(16))),
    aura: Some(AuraSpec {
        kinds: 16,
        relation: -1,
        bonus: BONUS,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 16,
            subject: DepartureSubject::AttachedToSource,
            relation: CastRelation::Any,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 6)],
    }],

    ..CardRules::EMPTY
};

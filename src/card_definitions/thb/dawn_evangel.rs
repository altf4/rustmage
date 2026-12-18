use crate::engine::Zone;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            destinations: &[Zone::Graveyard],
            subject: DepartureSubject::Enchanted { by_you: true },
            ..DepartureRule::ANY
        }),
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 2,
        }),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};

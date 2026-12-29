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
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 2,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};

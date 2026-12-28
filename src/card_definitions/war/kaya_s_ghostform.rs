use crate::engine::Zone;

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | PLANESWALKER_KIND as u8,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 1 | PLANESWALKER_KIND as u8,
        relation: 0,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            destinations: &[Zone::Graveyard, Zone::Exile],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL)],
    }],
    ..CardRules::EMPTY
};

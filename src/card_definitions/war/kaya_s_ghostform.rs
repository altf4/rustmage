use crate::engine::Zone;

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::your_permanent(
        CREATURE_KIND | PLANESWALKER_KIND,
    ))),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | PLANESWALKER_KIND,
        relation: CastRelation::You,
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

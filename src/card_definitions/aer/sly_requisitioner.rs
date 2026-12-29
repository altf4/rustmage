// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            relation: CastRelation::You,
            destinations: &[rustmage_card_types::engine::Zone::Graveyard],
            nontoken: true,
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5487), 1)],
    }],
    ..CardRules::EMPTY
};

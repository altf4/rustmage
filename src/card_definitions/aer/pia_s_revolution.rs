// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ARTIFACT_KIND,
            subject: DepartureSubject::OwnedBySourceController,
            destinations: &[rustmage_card_types::engine::Zone::Graveyard],
            nontoken: true,
            ..DepartureRule::ANY
        }),
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::may_for(PlayerSet::Targeted, 2),
            Instruction::damage(3),
            Instruction::Skip(1),
            Instruction::ReturnEventCardToHand,
        ],
    }],
    ..CardRules::EMPTY
};

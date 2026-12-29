const OPPOSING_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(OPPOSING_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND,
        relation: CastRelation::Opponent,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::DepartureOwner,
            amount: AmountValue::DeathEventPower,
            result: LibraryExile::Grant(ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::cast(ExileWindow::WhileExiled)
            }),
        }],
    )],
    ..CardRules::EMPTY
};

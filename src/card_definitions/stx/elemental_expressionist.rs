const fn hybrid(blue: u32) -> ManaCost {
    ManaCost {
        generic: 0,
        colored: [0, blue, 0, 4 - blue, 0, 0],
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
            targets: one(TargetRule::creature_you_control()),
            program: &[
                Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
                    crate::engine::SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
                ),
                Instruction::GrantTargetTriggerUntilEndOfTurn(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(
                DepartureRule {
                    subject: DepartureSubject::SelfOnly,
                    destinations: &[crate::engine::Zone::Exile],
                    ..DepartureRule::ANY
                },
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8983),
                amount: 1,
                tapped: false,
            }],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[hybrid(1), hybrid(2), hybrid(3), hybrid(4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

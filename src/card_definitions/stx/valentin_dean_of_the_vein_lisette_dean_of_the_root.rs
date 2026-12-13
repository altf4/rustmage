pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE.union(Keywords::LIFELINK),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingNontokenCreatureDeath {
            ability: 0,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8985),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

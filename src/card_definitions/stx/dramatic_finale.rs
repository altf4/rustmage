const TOKEN_BONUS: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: Some(true),
        artifact: false,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
const fn hybrid(white: u32) -> ManaCost {
    ManaCost {
        generic: 0,
        colored: [white, 0, 4 - white, 0, 0, 0],
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::StaticModifier(0, TOKEN_BONUS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::BattlefieldDepartureBatch(
            DepartureRule {
                kinds: 1,
                relation: CastRelation::You,
                destinations: &[crate::engine::Zone::Graveyard],
                nontoken: true,
                ..DepartureRule::ANY
            },
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(8984),
            amount: 1,
            tapped: false,
        }],
    }],
    extras: &CardExtras {
        static_modifiers: &[TOKEN_BONUS],
        cost_alternatives: &[hybrid(1), hybrid(2), hybrid(3), hybrid(4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

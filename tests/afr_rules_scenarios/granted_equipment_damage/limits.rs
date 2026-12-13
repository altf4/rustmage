use super::*;

mod lifetimes;

const HIT: TriggerCondition = TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
    subject: DamageSubject::Source,
    combat_only: false,
    opponent_only: true,
    one_or_more: false,
});
const BENEFIT: TriggeredAbility = TriggeredAbility {
    condition: HIT,
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
};
const BEARER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        program: &[Instruction::DamagePlayers(PlayerSet::Opponent, 1)],
        ..GRANT
    }],
    ..CardRules::EMPTY
};
const TURN: CardRules = CardRules {
    activated: &[
        EQUIP,
        ActivatedAbility {
            targets: EQUIP.targets,
            program: &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
            ..GRANT
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&HIT),
        ..BENEFIT
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 4,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentTrigger(0),
                StaticAbilityFragment::AttachmentTrigger(0),
            ],
        },
        StaticAbilityGroup {
            line: 7,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalTrigger {
                ability: 0,
                condition: StatValue::SourceUntapped,
            }],
        },
    ],
    ..GEAR
};
const LIFETIME: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerIncarnation(&HIT),
        ..BENEFIT
    }],
    ..TURN
};
const OPTIONAL_PLAYER: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        program: &[
            Instruction::MayOncePerTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
        ..BENEFIT
    }],
    ..TURN
};
const OPTIONAL_ABILITY: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        program: &[
            Instruction::MayOncePerAbilityEachTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
        ..BENEFIT
    }],
    ..TURN
};

fn hit(game: &mut Game, bearer: CardId) -> Vec<AttachmentTriggerView> {
    announce_activation(game, bearer, 0, None);
    act(game, Action::Pass);
    compare_action(game, Action::Pass);
    order_and_observe(game, bearer)
}

fn order_and_observe(game: &mut Game, bearer: CardId) -> Vec<AttachmentTriggerView> {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    let stack = game.observe(Player::P0).stack;
    assert_eq!(stack, game.observe(Player::P1).stack);
    stack
        .iter()
        .map(|packet| {
            let grant = *packet.attachment_trigger.as_deref().unwrap();
            assert_eq!(packet.source().unwrap().object, game.object_ref(bearer));
            assert_eq!(grant.recipient, game.object_ref(bearer));
            grant
        })
        .collect()
}

#[test]
fn attack_and_entry_observers_preserve_each_static_fragment() {
    const ATTACK: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::GrantedAttacks),
            ..BENEFIT
        }],
        ..TURN
    };
    const ENTRY: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::Granted(
                &TriggerCondition::CreatureEntersYou,
            )),
            ..BENEFIT
        }],
        ..TURN
    };
    let gear = Card::from_name("Short Bow").unwrap();
    let player = Player::P0;
    for (rules, attack) in [(&ATTACK, true), (&ENTRY, false)] {
        let _fixture = fixture_rules::activate(&[(gear, rules)]);
        let mut game = scenario(player);
        let bearer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let equipment = spawn(&mut game, player, gear, Zone::Battlefield);
        activate(&mut game, equipment, 0, Some(bearer));
        if attack {
            for _ in 0..8 {
                if game.state.pending == Pending::Attackers {
                    break;
                }
                act(&mut game, Action::Pass);
            }
            act(&mut game, Action::Attack { card: bearer });
            compare_action(&mut game, Action::FinishAttackers);
        } else {
            let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
            cast(&mut game, creature, None);
            act(&mut game, Action::Pass);
            compare_action(&mut game, Action::Pass);
        }
        let grants = order_and_observe(&mut game, bearer);
        check_fragments(&static_origins(&grants), game.object_ref(equipment));
        assert!(
            grants
                .iter()
                .all(|grant| grant.defender == attack.then_some(player.other()))
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 23);
    }
}

fn static_origins(receipts: &[AttachmentTriggerView]) -> Vec<StaticTriggerOrigin> {
    let mut origins: Vec<_> = receipts
        .iter()
        .filter_map(|grant| grant.static_origin)
        .collect();
    origins.sort_by_key(|origin| (origin.provider, origin.line, origin.fragment));
    origins
}

fn check_fragments(origins: &[StaticTriggerOrigin], provider: ObjectRef) -> u64 {
    assert_eq!(
        origins
            .iter()
            .map(|origin| (origin.line, origin.fragment))
            .collect::<Vec<_>>(),
        [(4, 0), (4, 1), (7, 0)]
    );
    let timestamp = origins[0].timestamp;
    assert!(
        origins
            .iter()
            .all(|origin| origin.provider == provider && origin.timestamp == timestamp)
    );
    timestamp
}

fn next_main(game: &mut Game, player: Player) {
    let turn = game.state.turn;
    for _ in 0..96 {
        if game.state.turn > turn && game.state.active == player && game.state.step == Step::Main1 {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("next main phase was never reached");
}

#[test]
fn each_static_fragment_and_timed_grant_has_its_own_turn_or_incarnation_limit() {
    let gear = Card::from_name("Short Bow").unwrap();
    let player = Player::P1;
    for (rules, resets_each_turn) in [(&TURN, true), (&LIFETIME, false)] {
        let _fixture = fixture_rules::activate(&[(gear, rules), (Card::GrizzlyBears, &BEARER)]);
        let mut game = scenario(player);
        let bearer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let other = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let equipment = spawn(&mut game, player, gear, Zone::Battlefield);
        let provider = game.object_ref(equipment);
        activate(&mut game, equipment, 0, Some(bearer));
        activate(&mut game, equipment, 1, Some(bearer));
        let first = hit(&mut game, bearer);
        assert_eq!(first.len(), 4);
        let origins = static_origins(&first);
        let first_time = check_fragments(&origins, provider);
        let timed = first
            .iter()
            .find(|grant| grant.static_origin.is_none())
            .unwrap();
        assert!(timed.origin.is_some());
        assert!(
            serde_json::to_value(timed)
                .unwrap()
                .get("static_origin")
                .is_none()
        );
        for viewer in [player, player.other()] {
            let observed = game.observe(viewer);
            let uses: Vec<_> = if resets_each_turn {
                observed
                    .triggered_this_turn
                    .iter()
                    .map(|used| (used.static_origin, used.origin))
                    .collect()
            } else {
                observed
                    .triggered_this_incarnation
                    .iter()
                    .map(|used| (used.static_origin, used.origin))
                    .collect()
            };
            assert_eq!(uses.len(), 4);
            assert!(
                origins
                    .iter()
                    .all(|origin| uses.contains(&(Some(*origin), None)))
            );
            assert!(uses.contains(&(None, timed.origin)));
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 24);
        assert!(hit(&mut game, bearer).is_empty());
        // Equipping the current bearer again does not interrupt its abilities.
        activate(&mut game, equipment, 0, Some(bearer));
        assert!(hit(&mut game, bearer).is_empty());

        activate(&mut game, equipment, 0, Some(other));
        let other_time = check_fragments(&static_origins(&hit(&mut game, other)), provider);
        settle(&mut game);
        activate(&mut game, equipment, 0, Some(bearer));
        let returned_time = check_fragments(&static_origins(&hit(&mut game, bearer)), provider);
        assert!(first_time < other_time && other_time < returned_time);
        settle(&mut game);
        assert!(hit(&mut game, bearer).is_empty());

        let second = spawn(&mut game, player, gear, Zone::Battlefield);
        activate(&mut game, second, 0, Some(bearer));
        let second_provider = game.object_ref(second);
        check_fragments(&static_origins(&hit(&mut game, bearer)), second_provider);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 33);
        next_main(&mut game, player);
        let fresh = hit(&mut game, bearer);
        assert_eq!(fresh.len(), if resets_each_turn { 6 } else { 0 });
        assert!(fresh.iter().all(|grant| grant.static_origin.is_some()));
    }
}

#[test]
fn accepting_an_optional_grant_leaves_each_declined_sibling_available_this_turn() {
    let gear = Card::from_name("Short Bow").unwrap();
    let player = Player::P0;
    for (rules, per_ability) in [(&OPTIONAL_PLAYER, false), (&OPTIONAL_ABILITY, true)] {
        let _fixture = fixture_rules::activate(&[(gear, rules), (Card::GrizzlyBears, &BEARER)]);
        let mut game = scenario(player);
        let bearer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let equipment = spawn(&mut game, player, gear, Zone::Battlefield);
        activate(&mut game, equipment, 0, Some(bearer));
        activate(&mut game, equipment, 1, Some(bearer));
        let first = hit(&mut game, bearer);
        assert_eq!(first.len(), 4);
        assert!(game.observe(player).triggered_this_turn.is_empty());
        for grant in first.iter().rev() {
            let accept = grant
                .static_origin
                .is_none_or(|origin| (origin.line, origin.fragment) == (4, 0));
            passes(&mut game);
            compare_action(&mut game, Action::ChooseOptional { accept });
        }
        assert_eq!(game.state.players[player.index()].life, 22);
        let uses = game.observe(player.other()).triggered_this_turn;
        assert_eq!(uses.len(), 2);
        assert!(
            uses.iter()
                .all(|used| used.per_ability_optional == per_ability
                    && used.controller == (!per_ability).then_some(player))
        );
        let remaining = hit(&mut game, bearer);
        assert_eq!(remaining.len(), 2);
        assert_eq!(
            static_origins(&remaining)
                .iter()
                .map(|origin| (origin.line, origin.fragment))
                .collect::<Vec<_>>(),
            [(4, 1), (7, 0)]
        );
        for _ in remaining {
            passes(&mut game);
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        assert_eq!(game.state.players[player.index()].life, 24);
        assert!(hit(&mut game, bearer).is_empty());
    }
}

//! WAR's opponent-wide land restrictions, exercised on the shared rules paths.
use crate::support::*;
use rustmage as _;
use rustmage_core::PermanentType;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TOMIK_RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentLandTargetingProhibited],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentGraveyardLandPlaysProhibited],
        },
    ],
    ..CardRules::EMPTY
};

const PERMANENT_TYPES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardPermanentTypes],
    }],
    ..CardRules::EMPTY
};

const fn object_in(zone: TargetZone) -> TargetRule {
    TargetRule::Object(ObjectTarget {
        zone,
        ..ObjectTarget::ANY
    })
}

const MIXED_TARGET: TargetRule = TargetRule::Union(&[
    object_in(TargetZone::Battlefield),
    object_in(TargetZone::Graveyard),
]);
const EXILE_RULES: CardRules = CardRules {
    effect: Effect::Spell(one(MIXED_TARGET), &[Instruction::EXILE]),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[track_caller]
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const RETARGET_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[TargetRule::SPELL, TargetRule::ABILITY])),
        program: &[Instruction::ChangeOneStackTargetToSource],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_resolving_player_can_redirect_only_one_occurrence_to_the_live_source() {
    const TWO_TARGETS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            &[],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Merfolk Trickster"), &RETARGET_SOURCE),
        (named("Shock"), &TWO_TARGETS),
    ]);
    let player = Player::P0;
    let caster = player.other();
    let mut game = scenario(caster);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    let original = put(&mut game, caster, "Shock", Zone::Hand);
    announce(
        &mut game,
        original,
        &[Target::Card(first), Target::Card(second)],
    );
    act(&mut game, Action::Pass);
    let source = put(&mut game, player, "Merfolk Trickster", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(original),
        },
    );

    for blink in [false, true] {
        let mut prevented = game.clone();
        if blink {
            prevented.move_object(source, Zone::Hand);
            // Preserve the fresh incarnation without putting its own entry
            // trigger above the stale trigger this branch is testing.
            prevented.move_object_raw(source, Zone::Battlefield);
        } else {
            prevented.state.objects[source as usize].gained_keywords = Keywords::HEXPROOF;
        }
        pass_pair(&mut prevented);
        assert_eq!(prevented.state.pending, Pending::Priority);
        assert_eq!(
            prevented.state.stack[0].targets,
            game.state.stack[0].targets
        );
    }

    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Retarget { player });
    let exact = game.object_ref(source);
    for viewer in [player, caster] {
        let choice = game.observe(viewer).retarget.unwrap();
        assert_eq!(choice.required_target, Some(exact));
        assert_eq!(choice.item.controller, caster);
    }
    reject(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(second),
        },
    );
    let original_packet = game.state.stack[0].clone();
    let mut declined = game.clone();
    act(&mut declined, Action::FinishStackTargets);
    assert_eq!(declined.state.stack[0].targets, original_packet.targets);
    for selected in [0, 1] {
        let mut raw = game.clone();
        let mut indexed = game.clone();
        let choice = Action::SetStackTarget {
            index: selected,
            target: Target::Card(source),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut raw, choice);
        assert_eq!(indexed.snapshot(), raw.snapshot());
        assert_eq!(raw.state.pending, Pending::Priority);
        let changed = &raw.state.stack[0];
        assert_eq!(changed.id, original_packet.id);
        assert_eq!(changed.controller, caster);
        assert_eq!(changed.targets[selected as usize].object, Some(exact));
        assert_eq!(
            changed.targets[selected as usize].group,
            original_packet.targets[selected as usize].group
        );
        assert_eq!(
            changed.targets[1 - selected as usize],
            original_packet.targets[1 - selected as usize]
        );
    }
}

#[test]
fn redirecting_an_activated_ability_notifies_its_controllers_target_observer() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature,
            &[Instruction::GainControlEventPermanentWhileSourceControlled],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Merfolk Trickster"), &RETARGET_SOURCE),
        (named("Hill Giant"), &OBSERVER),
    ]);
    let player = Player::P0;
    let rival = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original_target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let jailer = put(&mut game, player, "Akroan Jailer", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: jailer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, target(original_target));
    pay(&mut game);
    let ability = game.state.stack[0].id;
    act(&mut game, Action::Pass);
    let source = put(&mut game, rival, "Merfolk Trickster", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(ability),
        },
    );
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Retarget { player: rival });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(source),
        },
    );
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.object_view(source).controller, player);
    assert!(game.object_view(source).tapped);
    assert!(!game.object_view(original_target).tapped);
}

#[test]
fn land_targeting_veto_uses_the_spells_controller_in_both_zones_and_retargeting() {
    let provider = named("Hill Giant");
    let exile = named("Shock");
    let _rules = fixture_rules::activate(&[(provider, &TOMIK_RULES), (exile, &EXILE_RULES)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let permanent = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let modal = put(&mut game, opponent, "Tangled Florahedron", Zone::Graveyard);
        let lands = [player, opponent].map(|owner| {
            [
                put(&mut game, owner, "Forest", Zone::Battlefield),
                put(&mut game, owner, "Mountain", Zone::Graveyard),
            ]
        });
        let spell = spawn(&mut game, opponent, exile, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        for land in lands.iter().copied().flatten() {
            reject(&mut game, target(land));
        }
        assert!(game.legal_actions().contains(&target(modal)));
        act(&mut game, target(permanent));
        pay(&mut game);

        act(&mut game, Action::Pass);
        let change_targets = put(&mut game, player, "Bolt Bend", Zone::Hand);
        cast(&mut game, change_targets, Some(Target::Spell(spell)));
        pass_pair(&mut game);
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
        for land in lands.iter().copied().flatten() {
            reject(
                &mut game,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Card(land),
                },
            );
        }
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(modal),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        assert_eq!(game.object_view(modal).zone, Zone::Exile);
        assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);

        let own_spell = spawn(&mut game, player, exile, Zone::Hand);
        if game.actor() != Some(player) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, own_spell, Some(Target::Card(lands[1][0])));
        settle(&mut game);
        assert_eq!(game.object_view(lands[1][0]).zone, Zone::Exile);
    }
}

#[test]
fn entering_land_targeting_prohibition_revalidates_an_announced_land_target() {
    let player = Player::P0;
    let provider_def = named("Hill Giant");
    let exile = named("Shock");
    let _rules = fixture_rules::activate(&[(provider_def, &TOMIK_RULES), (exile, &EXILE_RULES)]);
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let spell = spawn(&mut game, player, exile, Zone::Hand);
    let provider = spawn(&mut game, player.other(), provider_def, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(land)));
    act(&mut game, Action::Pass);
    cast(&mut game, provider, None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn opponent_graveyard_land_plays_are_denied_for_ordinary_and_modal_land_faces() {
    let provider = named("Hill Giant");
    let types = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(provider, &TOMIK_RULES), (types, &PERMANENT_TYPES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let restriction = spawn(&mut game, player.other(), provider, Zone::Battlefield);
        let permission = spawn(&mut game, player, types, Zone::Battlefield);
        put(&mut game, player, "Conduit of Worlds", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let modal = put(&mut game, player, "Tangled Florahedron", Zone::Graveyard);
        let hand_land = put(&mut game, player, "Island", Zone::Hand);
        let permission = game.object_ref(permission);
        let ordinary = Action::PlayLand { card: land };
        let granted = Action::PlayGraveyardPermanent {
            card: land,
            permission,
            permanent_type: PermanentType::Land,
        };
        let back = Action::PlayPermittedLandBack {
            object: game.object_ref(modal),
            permission: LandPlayPermission::GraveyardType { source: permission },
        };
        for action in [&ordinary, &granted, &back] {
            reject(&mut game, action.clone());
        }
        assert!(
            game.legal_actions()
                .contains(&Action::PlayLand { card: hand_land })
        );
        assert!(
            game.legal_actions()
                .contains(&Action::PlayGraveyardPermanent {
                    card: modal,
                    permission,
                    permanent_type: PermanentType::Creature,
                })
        );

        game.move_object(restriction, Zone::Graveyard);
        for action in [&ordinary, &granted, &back] {
            assert!(game.legal_actions().contains(action));
            let mut branch = game.clone();
            act(&mut branch, action.clone());
            let id = if *action == back { modal } else { land };
            assert_eq!(branch.object_view(id).zone, Zone::Battlefield);
            assert_ne!(branch.current_kinds(id) & 2, 0);
        }
    }
}

#[test]
fn single_retarget_of_graceful_takedown_lists_an_unbounded_group_in_linear_work() {
    use rustmage_core::engine::replacements::TokenGroupView;

    const WICKED_ROLE: Card = Card::from_catalogue_id(5248);
    let _rules = fixture_rules::activate(&[(named("Merfolk Trickster"), &RETARGET_SOURCE)]);
    let player = Player::P0;
    let rival = player.other();
    let mut previous = None;
    for width in [16, 64] {
        let mut game = scenario(player);
        let cohort: Vec<_> = (0..width)
            .map(|_| put(&mut game, player, "Grizzly Bears", Zone::Battlefield))
            .collect();
        for &id in &cohort {
            let recipient = game.object_ref(id);
            let _ = game.create_token_groups_attached(
                rival,
                &[TokenGroupView {
                    token: WICKED_ROLE,
                    amount: 1,
                    tapped: false,
                }],
                None,
                true,
                Some(recipient),
            );
        }
        let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, rival, "Hill Giant", Zone::Battlefield);
        let original = spawn(&mut game, player, named("Graceful Takedown"), Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: original });
        for &id in &cohort {
            act(&mut game, target(id));
        }
        act(&mut game, Action::FinishTargets);
        act(&mut game, target(other));
        act(&mut game, target(enemy));
        pay(&mut game);

        let source = put(&mut game, player, "Merfolk Trickster", Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(original),
            },
        );
        let aura = put(&mut game, player, "Feral Invocation", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(source)));
        pass_pair(&mut game);

        let mut conflicting = game.clone();
        let exact = conflicting.object_ref(source);
        conflicting.state.stack[0].targets[width] = BoundTarget {
            group: 1,
            target: Target::Card(source),
            object: Some(exact),
        };
        pass_pair(&mut conflicting);
        assert_eq!(conflicting.state.pending, Pending::Priority);
        assert_eq!(
            conflicting.state.stack[0].targets[width].object,
            Some(exact)
        );

        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Retarget { player });
        let last = Action::SetStackTarget {
            index: width as u32,
            target: Target::Card(source),
        };
        let menu = game.legal_actions();
        let changed_slots = menu
            .iter()
            .filter_map(|action| match action {
                Action::SetStackTarget { index, target } if *target == Target::Card(source) => {
                    Some(*index)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(changed_slots, (0..=width as u32).collect::<Vec<_>>());
        let mut low = 0;
        let mut high = 1 << 24;
        while low < high {
            let midpoint = (low + high) / 2;
            Game::limit_next_legality_check(midpoint);
            if game.legal_actions() == menu {
                high = midpoint;
            } else {
                low = midpoint + 1;
            }
        }
        let work = low;
        let index = menu.iter().position(|action| *action == last).unwrap();
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, last);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        if let Some(before) = previous {
            // Four times the bound targets can cost at most five times the work.
            assert!(
                work <= before * 5,
                "{width} targets used {work} units; 16 used {before}"
            );
        }
        previous = Some(work);
    }
}

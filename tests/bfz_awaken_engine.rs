use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

#[path = "support/bfz_awaken.rs"]
mod awaken;
use awaken::{COST, TARGETED, announce_awaken};

const UNTARGETED: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: COST,
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                Instruction::draw(2),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn assert_awakened(game: &Game, land: CardId, counters: u64) {
    let view = game.object_view(land);
    assert_eq!(
        view.kinds & (LAND_KIND | CREATURE_KIND),
        LAND_KIND | CREATURE_KIND
    );
    assert!(view.has_subtype("Island") && view.has_subtype("Elemental"));
    assert!(view.keywords.contains(Keywords::HASTE));
    assert_eq!(view.counters.get(CounterKind::PlusOne), counters);
    assert_eq!(
        stats(game, land),
        (i128::from(counters), i128::from(counters))
    );
}

#[test]
fn awaken_preserves_the_original_target_and_resolves_each_surviving_group() {
    let printed = Card::from_name("Unsummon").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &TARGETED)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, printed, Zone::Hand);
    let creature = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let opposing_land = put(&mut game, other, "Island", Zone::Battlefield);
    let route = announce_awaken(&game, spell, PaidCastOrigin::Ordinary);
    reject(&mut game, route.clone());

    let land = put(&mut game, player, "Island", Zone::Battlefield);
    let response = put(&mut game, other, "Boomerang", Zone::Hand);
    let burn = put(&mut game, other, "Shock", Zone::Hand);
    act(&mut game, route);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, creature);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing_land),
        },
    );
    target(&mut game, land);
    finish_targets(&mut game);
    pay(&mut game);
    let packet = &game.state.stack[0];
    assert_eq!(packet.cast.unwrap().printed_mana_alternative, Some(COST));
    assert_eq!(packet.mana_value(), 1);
    assert_eq!(
        packet
            .targets
            .iter()
            .map(|bound| bound.group)
            .collect::<Vec<_>>(),
        [0, 1]
    );

    let saved = game.snapshot();
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_awakened(&game, land, 3);
    assert!(
        game.legal_actions()
            .contains(&Action::TapMana { card: land })
    );
    game.begin_turn();
    assert_awakened(&game, land, 3);

    game.restore(&saved).unwrap();
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).counters.plus_one, 0);

    game.restore(&saved).unwrap();
    act(&mut game, Action::Pass);
    cast(&mut game, burn, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_awakened(&game, land, 3);
}

#[test]
fn losing_the_only_awaken_target_prevents_the_entire_spell_from_resolving() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &UNTARGETED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    let answer = put(&mut game, player.other(), "Boomerang", Zone::Hand);
    let route = announce_awaken(&game, spell, PaidCastOrigin::Ordinary);
    act(&mut game, route);
    target(&mut game, land);
    finish_targets(&mut game);
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, answer, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn ordinary_external_and_free_casts_keep_the_ordinary_spell_program() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SpellAlternativeManaCost(COST)],
        }],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Hedron Archive").unwrap();
    let _fixture =
        fixture_rules::activate(&[(Card::Divination, &UNTARGETED), (provider, &PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let expertise = put(&mut game, player, "Baral's Expertise", Zone::Hand);
    let awaken = announce_awaken(&game, spell, PaidCastOrigin::Ordinary);
    assert!(game.legal_actions().contains(&awaken));
    let alternative = Action::AnnounceCastWithManaAlternative {
        object: game.object_ref(spell),
        provider: game.object_ref(source),
        face: CastFace::Normal,
        cost: COST,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let saved = game.snapshot();
    for action in [Action::AnnounceCast { card: spell }, alternative] {
        act(&mut game, action);
        pay(&mut game);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.cast.unwrap().printed_mana_alternative, None);
        assert!(packet.targets.is_empty());
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.object_view(land).kinds, LAND_KIND);
        game.restore(&saved).unwrap();
    }

    cast(&mut game, expertise, Some(Target::Card(creature)));
    pass_pair(&mut game);
    let paid_resolution = announce_awaken(&game, spell, PaidCastOrigin::PaidResolution);
    reject(&mut game, paid_resolution);
    let object = game.object_ref(spell);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.cast.unwrap().method, CastMethod::Free);
    assert!(packet.targets.is_empty());
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(land).kinds, LAND_KIND);
}

#[test]
fn an_awakened_spell_copy_retargets_the_land_group_and_keeps_its_effect() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &UNTARGETED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let original_land = put(&mut game, player, "Island", Zone::Battlefield);
    let copy_land = put(&mut game, player, "Island", Zone::Battlefield);
    let opposing_land = put(&mut game, player.other(), "Island", Zone::Battlefield);
    let engine = put(&mut game, player, "Lithoform Engine", Zone::Battlefield);
    let route = announce_awaken(&game, spell, PaidCastOrigin::Ordinary);
    act(&mut game, route);
    target(&mut game, original_land);
    finish_targets(&mut game);
    pay(&mut game);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: engine,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    finish_targets(&mut game);
    pay(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(opposing_land),
        },
    );
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(copy_land),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.cast.unwrap().printed_mana_alternative, Some(COST));
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    settle(&mut game);
    assert_awakened(&game, original_land, 3);
    assert_awakened(&game, copy_land, 3);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
}

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const SOURCE: &str = "Red Sun's Twilight";
const fn graveyard_spell(kinds: u8) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

const fn graveyard_role(base: &'static TargetRule) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::ManaValueAtMost {
            base,
            amount: AmountValue::ChosenX,
            maximum: None,
        },
        min: 0,
        max: 1,
    }
}
const PROGRAM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            graveyard_role(&graveyard_spell(8)),
            graveyard_role(&graveyard_spell(4)),
        ]),
        &[
            Instruction::CastTargetedGraveyardFreeRemembering,
            Instruction::CopyRememberedResolutionSpells {
                minimum_x: 10,
                copies: 2,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_card(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn announce_at_x(game: &mut Game, source: CardId, x: u32) {
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseX { value: x });
}

fn cast_from_offer(game: &mut Game, id: CardId, face: CastFace, target: Option<Target>) {
    let object = game.object_ref(id);
    act(game, Action::CastExiledDuringResolution { object, face });
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if game.state.announcing.is_some() {
        pay(game);
    }
}

#[test]
fn copying_committed_casts_allows_any_order_and_independent_new_targets() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &PROGRAM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, SOURCE, Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    announce_at_x(&mut game, source, 10);
    reject(&mut game, choose_card(sorcery));
    reject(&mut game, choose_card(enemy));
    act(&mut game, choose_card(instant));
    reject(&mut game, choose_card(instant));
    act(&mut game, choose_card(sorcery));
    pay(&mut game);
    assert_eq!(game.state.stack[0].targets[0].group, 0);
    assert_eq!(game.state.stack[0].targets[1].group, 1);
    pass_pair(&mut game);
    cast_from_offer(&mut game, sorcery, CastFace::Normal, None);
    cast_from_offer(
        &mut game,
        instant,
        CastFace::Normal,
        Some(Target::Player(player.other())),
    );
    let sorcery_spell = game.state.stack[0].id;
    let instant_spell = game.state.stack[1].id;
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::FinishResolutionCasts);

    let before = game.snapshot();
    let order = game.observe(player.other()).spell_copy_order.unwrap();
    assert_eq!(
        order
            .iter()
            .map(|c| (c.original, c.remaining))
            .collect::<Vec<_>>(),
        [(sorcery_spell, 2), (instant_spell, 2)]
    );
    reject(
        &mut game,
        Action::ChooseSpellCopyOrder { original: u64::MAX },
    );
    let choose_first = Action::ChooseSpellCopyOrder {
        original: instant_spell,
    };
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choose_first)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose_first);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(
        &mut indexed,
        Action::ChooseSpellCopyOrder {
            original: sorcery_spell,
        },
    );
    assert_eq!(
        indexed.state.stack[2].source.unwrap().card,
        named("Divination")
    );
    assert!(matches!(
        indexed.state.pending,
        Pending::SpellCopyOrder { .. }
    ));

    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(player),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    act(
        &mut game,
        Action::ChooseSpellCopyOrder {
            original: sorcery_spell,
        },
    );
    act(
        &mut game,
        Action::ChooseSpellCopyOrder {
            original: instant_spell,
        },
    );
    act(&mut game, Action::FinishStackTargets);
    assert_eq!(
        game.state.stack[2..]
            .iter()
            .map(|spell| spell.source.unwrap().card)
            .collect::<Vec<_>>(),
        [
            named("Shock"),
            named("Divination"),
            named("Shock"),
            named("Divination")
        ]
    );
    assert!(game.state.stack[2..].iter().all(|spell| spell.is_copy));
    assert_eq!(
        game.state.players[player.index()].instant_sorcery_cast_this_turn,
        3
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(game.state.players[player.other().index()].life, 16);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 6);
    assert_eq!(game.object_view(sorcery).zone, Zone::Exile);
    assert_eq!(game.object_view(instant).zone, Zone::Exile);
}

#[test]
fn below_the_copy_threshold_a_later_cast_can_target_the_first_spell() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &PROGRAM)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, SOURCE, Zone::Hand);
    let instant = put(&mut game, player, "Negate", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
    announce_at_x(&mut game, source, 9);
    act(&mut game, choose_card(instant));
    act(&mut game, choose_card(sorcery));
    pay(&mut game);
    pass_pair(&mut game);

    cast_from_offer(&mut game, sorcery, CastFace::Normal, None);
    let first = Target::Spell(sorcery);
    cast_from_offer(&mut game, instant, CastFace::Normal, Some(first));
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack.iter().all(|spell| !spell.is_copy));
    assert!(game.observe(player).spell_copy_order.is_none());
    settle(&mut game);
    assert_eq!(game.object_view(sorcery).zone, Zone::Exile);
    assert_eq!(game.object_view(instant).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn a_split_card_can_fill_both_roles_but_only_its_chosen_face_is_cast_once() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &PROGRAM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, SOURCE, Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Graveyard);
    let split = put(&mut game, player, "Flotsam // Jetsam", Zone::Graveyard);
    let combined = named("Flotsam // Jetsam").fixed_mana_value() as u32;
    assert_eq!(combined, 8);
    let mut below = game.clone();
    announce_at_x(&mut below, source, combined - 1);
    reject(&mut below, choose_card(split));
    assert!(below.legal_actions().contains(&choose_card(instant)));

    announce_at_x(&mut game, source, 10);
    act(&mut game, choose_card(split));
    act(&mut game, choose_card(split));
    pay(&mut game);
    pass_pair(&mut game);
    let offer = game.observe(player).resolution_free_casts.unwrap();
    assert_eq!(offer.origin, Zone::Graveyard);
    assert_eq!(offer.remaining, [game.object_ref(split)]);
    cast_from_offer(&mut game, split, CastFace::SplitLeft, None);
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.state.stack.len(), 3);
    assert_eq!(game.state.stack[0].source.unwrap().id, split);
    assert!(
        game.state
            .stack
            .iter()
            .all(|s| s.source.unwrap().card == named("Flotsam"))
    );
    assert!(!game.state.stack[0].is_copy);
    assert!(game.state.stack[1..].iter().all(|s| s.is_copy));
    assert_eq!(
        game.state.players[player.index()].instant_sorcery_cast_this_turn,
        2
    );
}

#[test]
fn a_declined_or_stale_target_is_never_counted_as_a_cast_or_copied() {
    let _rules = fixture_rules::activate(&[(named(SOURCE), &PROGRAM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, SOURCE, Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
    announce_at_x(&mut game, source, 10);
    act(&mut game, choose_card(instant));
    act(&mut game, choose_card(sorcery));
    pay(&mut game);
    for stale in [false, true] {
        let mut branch = game.clone();
        if stale {
            branch.move_object(sorcery, Zone::Exile);
            branch.move_object(sorcery, Zone::Graveyard);
        }
        pass_pair(&mut branch);
        let offered = branch.observe(player).resolution_free_casts.unwrap();
        assert_eq!(
            offered.remaining.contains(&branch.object_ref(sorcery)),
            !stale
        );
        cast_from_offer(
            &mut branch,
            instant,
            CastFace::Normal,
            Some(Target::Player(player.other())),
        );
        act(&mut branch, Action::FinishResolutionCasts);
        assert_eq!(branch.observe(player).decision, "retarget");
        act(&mut branch, Action::FinishStackTargets);
        act(&mut branch, Action::FinishStackTargets);
        assert_eq!(branch.state.stack.len(), 3);
        assert!(
            branch
                .state
                .stack
                .iter()
                .all(|s| s.source.unwrap().card == named("Shock"))
        );
        assert_eq!(branch.object_view(sorcery).zone, Zone::Graveyard);
        assert_eq!(
            branch.state.players[player.index()].instant_sorcery_cast_this_turn,
            2
        );
    }
}

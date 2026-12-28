use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

#[path = "hou_support/aftermath.rs"]
mod fixture;
use fixture::AFTERMATH_THREAT;

fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn aftermath_threat() -> fixture_rules::Guard {
    fixture_rules::activate(&[(Card::from_name("Threat").unwrap(), &AFTERMATH_THREAT)])
}

#[test]
fn aftermath_uses_the_exact_graveyard_face_and_exiles_on_every_stack_departure() {
    let p = Player::P0;
    let physical = Card::from_name("Thrash // Threat").unwrap();
    let [left, right] = physical.split_faces().unwrap();
    let _rules = fixture_rules::activate(&[(right, &AFTERMATH_THREAT)]);
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Thrash // Threat", Zone::Hand);
    let ally = put(&mut game, p, "Moss Viper", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let responses = ["Cancel", "Unsubstantiate", "Memory Lapse"]
        .map(|name| put(&mut game, p.other(), name, Zone::Hand));
    assert_eq!(game.object_view(spell).card, physical);
    assert_eq!(physical.fixed_mana_value(), 6);
    assert_eq!(game.object_view(spell).name, "Thrash // Threat");
    assert_eq!(game.object_view(spell).kinds & 12, 12);

    reject(&mut game, split(spell, SplitHalf::Right));
    act(&mut game, split(spell, SplitHalf::Left));
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    for id in [ally, victim] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().source.unwrap().card, left);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).card, physical);
    assert!(
        !game
            .legal_actions()
            .contains(&split(spell, SplitHalf::Left))
    );

    game.state.players[p.index()].mana = [0, 0, 0, 1, 1, 2];
    act(&mut game, split(spell, SplitHalf::Right));
    pay(&mut game);
    let stack = game.state.stack.last().unwrap();
    assert_eq!(stack.source.unwrap().card, right);
    assert_eq!(stack.mana_value(), 4);
    assert_eq!(stack.cast.unwrap().face, CastFace::SplitRight);
    assert_eq!(stack.cast.unwrap().origin, Zone::Graveyard);
    assert_eq!(stack.cast.unwrap().payment, [0, 0, 0, 1, 1, 2]);
    assert_eq!(game.object_view(spell).name, "Threat");
    assert_eq!(game.object_view(spell).kinds & 12, 4);

    for response in responses {
        let mut disrupted = game.clone();
        act(&mut disrupted, Action::Pass);
        cast(&mut disrupted, response, Some(Target::Spell(spell)));
        settle(&mut disrupted);
        assert_eq!(disrupted.object_view(spell).zone, Zone::Exile);
        assert_eq!(disrupted.object_view(spell).card, physical);
        assert_eq!(disrupted.controlled_token_ids(p).count(), 0);
    }
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(spell).card, physical);
    let beast = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, beast), (4, 4));
    assert!(game.keywords(beast).contains(Keywords::TRAMPLE));
}

#[test]
fn aftermath_competes_with_a_linked_exile_replacement_without_marking_spell_copies() {
    let _rules = aftermath_threat();
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let card = put(&mut game, player, "Thrash // Threat", Zone::Graveyard);
    let valgavoth = put(
        &mut game,
        opponent,
        "Valgavoth, Terror Eater",
        Zone::Battlefield,
    );
    let reversal = put(&mut game, opponent, "Narset's Reversal", Zone::Hand);
    act(&mut game, split(card, SplitHalf::Right));
    pay(&mut game);

    let mut copied = game.clone();
    act(&mut copied, Action::Pass);
    cast(&mut copied, reversal, Some(Target::Spell(card)));
    pass_pair(&mut copied);
    assert_eq!(copied.object_view(card).zone, Zone::Exile);
    let copy = copied.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.source.unwrap().card.name(), "Threat");
    assert!(!copied.object_view(copy.source.unwrap().id).exile_on_exit);
    settle(&mut copied);
    assert_eq!(copied.controlled_token_ids(player).count(), 0);
    assert_eq!(copied.controlled_token_ids(opponent).count(), 1);

    pass_pair(&mut game);
    let exile_source = game.object_ref(valgavoth);
    let linked = ZoneReplacementKind::ExileLinked {
        source: exile_source,
    };
    assert_eq!(game.state.pending, Pending::ZoneReplacement { player });
    assert_eq!(
        game.observe(player)
            .zone_replacement_choice
            .unwrap()
            .choices,
        [ZoneReplacementKind::Exile, linked],
    );
    for effect in [ZoneReplacementKind::Exile, linked] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        assert_eq!(branch.object_view(card).zone, Zone::Exile);
        assert_eq!(branch.object_view(card).card.name(), "Thrash // Threat");
        assert_eq!(
            branch
                .observe(opponent)
                .linked_exile
                .iter()
                .any(|row| { row.source == exile_source && row.exiled == branch.object_ref(card) }),
            effect == linked,
        );
        assert_eq!(branch.controlled_token_ids(player).count(), 1);
    }
}

#[test]
fn aftermath_respects_origin_restrictions_under_independent_free_permissions() {
    let _rules = aftermath_threat();
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "One with the Multiverse",
        Zone::Battlefield,
    );
    let permission = game.object_ref(source);
    let hand = put(&mut game, player, "Thrash // Threat", Zone::Hand);
    let top = put(&mut game, player, "Thrash // Threat", Zone::Library);
    let own_grave = put(&mut game, player, "Thrash // Threat", Zone::Graveyard);
    let opposing_grave = put(
        &mut game,
        player.other(),
        "Thrash // Threat",
        Zone::Graveyard,
    );
    put(&mut game, player, "Moss Viper", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    for card in [hand, top] {
        let free = |face| Action::AnnounceFreeFromPermission {
            card,
            face,
            flash_surcharge: false,
            permission,
        };
        assert!(game.legal_actions().contains(&free(CastFace::SplitLeft)));
        reject(&mut game, free(CastFace::SplitRight));
    }
    reject(&mut game, split(opposing_grave, SplitHalf::Right));

    let right = split(own_grave, SplitHalf::Right);
    assert!(game.legal_actions().contains(&right));
    let mut banned = game.clone();
    put(
        &mut banned,
        player.other(),
        "Drannith Magistrate",
        Zone::Battlefield,
    );
    reject(&mut banned, right.clone());

    let mut opponent_turn = scenario(player.other());
    let card = put(
        &mut opponent_turn,
        player,
        "Thrash // Threat",
        Zone::Graveyard,
    );
    act(&mut opponent_turn, Action::Pass);
    assert_eq!(opponent_turn.actor(), Some(player));
    reject(&mut opponent_turn, split(card, SplitHalf::Right));

    put(
        &mut game,
        player,
        "Lier, Disciple of the Drowned",
        Zone::Battlefield,
    );
    let granted = |half| Action::AnnounceSplit {
        card: own_grave,
        half,
        method: CastMethod::GrantedFlashback,
        flash_surcharge: false,
    };
    assert!(game.legal_actions().contains(&granted(SplitHalf::Left)));
    act(&mut game, granted(SplitHalf::Right));
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::GrantedFlashback,
    );
    settle(&mut game);
    assert_eq!(game.object_view(own_grave).zone, Zone::Exile);
}

#[test]
fn aftermath_accepts_an_external_permission_to_cast_from_an_opposing_graveyard() {
    const OPPONENT_FREE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CastOpponentGraveyardFreeThenExile],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Threat").unwrap(), &AFTERMATH_THREAT),
        (Card::from_name("Opt").unwrap(), &OPPONENT_FREE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let owned = put(&mut game, player, "Thrash // Threat", Zone::Graveyard);
    let borrowed = put(&mut game, opponent, "Thrash // Threat", Zone::Graveyard);
    let opt = put(&mut game, player, "Opt", Zone::Hand);
    let bounce = put(&mut game, opponent, "Unsubstantiate", Zone::Hand);
    put(&mut game, player, "Moss Viper", Zone::Battlefield);
    put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    assert!(
        game.legal_actions()
            .contains(&split(owned, SplitHalf::Right))
    );
    reject(&mut game, split(borrowed, SplitHalf::Right));

    cast(&mut game, opt, None);
    pass_pair(&mut game);
    let candidate = game.object_ref(borrowed);
    let offer = |face| Action::CastExiledDuringResolution {
        object: candidate,
        face,
    };
    assert!(game.legal_actions().contains(&offer(CastFace::SplitLeft)));
    act(&mut game, offer(CastFace::SplitRight));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let paid = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(paid.origin, Zone::Graveyard);
    assert_eq!(paid.method, CastMethod::Free);
    assert_eq!(paid.payment, [0; 6]);
    assert_eq!(game.object_view(borrowed).owner, opponent);
    assert_eq!(game.object_view(borrowed).controller, player);
    assert!(game.object_view(borrowed).exile_on_exit);

    if game.actor() == Some(player) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, bounce, Some(Target::Spell(borrowed)));
    settle(&mut game);
    assert_eq!(game.object_view(borrowed).zone, Zone::Exile);
    assert_eq!(game.object_view(borrowed).owner, opponent);
    assert_eq!(game.object_view(owned).zone, Zone::Graveyard);
}

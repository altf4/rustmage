use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn poison(game: &Game, player: Player) -> u64 {
    game.observe(player).players[player.index()].poison_counters
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
    passes(game);
    assert_eq!(game.state.pending, Pending::Blockers);
}

fn damage(game: &mut Game, player: Player, expected: u64) {
    act(game, Action::FinishBlockers);
    for _ in 0..12 {
        if poison(game, player) == expected {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("no combat poison");
}

#[test]
fn one_green_toxic_creatures_actual_hits_use_printed_toxic_and_immediate_haste() {
    let p = Player::P1;
    for (card, toxic, power, keyword) in [
        ("Branchblight Stalker", 2, 3, Keywords::NONE),
        ("Ichorspit Basilisk", 1, 1, Keywords::DEATHTOUCH),
        (
            "Paladin of Predation",
            6,
            6,
            Keywords::NO_POWER_LE_TWO_BLOCKERS,
        ),
        ("Tyrranax Atrocity", 3, 4, Keywords::HASTE),
        (
            "Tyrranax Rex",
            4,
            8,
            Keywords::HASTE.union(Keywords::TRAMPLE),
        ),
    ] {
        let mut game = scenario(p);
        let source = put(&mut game, p, card, Zone::Battlefield);
        assert!(
            game.object_view(source).keywords.contains(keyword),
            "{card}"
        );
        if keyword.contains(Keywords::HASTE) {
            game.state.objects[source as usize].summoning_sick = true;
        }
        attack(&mut game, source);
        damage(&mut game, p.other(), toxic);
        assert_eq!(
            game.observe(p).players[p.other().index()].life,
            20 - power,
            "{card}"
        );
    }
}

#[test]
fn one_green_toxic_creatures_contaminator_proliferates_its_combat_poison() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Bloated Contaminator", Zone::Battlefield);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    attack(&mut game, source);
    damage(&mut game, p.other(), 1);
    settle_combat_proliferation(&mut game, p);
    assert_eq!(poison(&game, p.other()), 2);
}

fn settle_combat_proliferation(game: &mut Game, p: Player) {
    for _ in 0..8 {
        if game.observe(p).proliferate_choice.is_some() {
            act(game, Action::ProliferatePlayer { player: p.other() });
            act(game, Action::FinishProliferate);
            return;
        }
        act(game, Action::Pass);
    }
    panic!("expected proliferation");
}

#[test]
fn one_green_toxic_creatures_paladin_checks_blockers_actual_power() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Paladin of Predation", Zone::Battlefield);
    let small = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let large = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    attack(&mut game, source);
    reject(
        &mut game,
        Action::Block {
            blocker: small,
            attacker: source,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: large,
        attacker: source
    }));
}

#[test]
fn one_green_toxic_creatures_rex_ignores_counterspell_and_wards_on_battlefield() {
    let p = Player::P0;
    for pays_ward in [false, true] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Tyrranax Rex", Zone::Hand);
        let counter = put(&mut game, p.other(), "Essence Scatter", Zone::Hand);
        let bounce = put(&mut game, p.other(), "Unsummon", Zone::Hand);
        cast(&mut game, source, None);
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(source)));
        settle(&mut game);
        assert_eq!(game.object_view(counter).zone, Zone::Graveyard);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);

        if game.actor() == Some(p) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, bounce, Some(Target::Card(source)));
        passes(&mut game);
        assert_eq!(game.actor(), Some(p.other()));
        if pays_ward {
            act(
                &mut game,
                Action::PayResolutionMana {
                    payment: [4, 0, 0, 0, 0, 0],
                },
            );
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(source).zone,
            if pays_ward {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn one_green_toxic_creatures_brutalizer_proliferates_only_after_payment() {
    let p = Player::P1;
    for pays in [false, true] {
        let mut game = scenario(p);
        game.state.players[p.other().index()].poison_counters = 1;
        let source = put(&mut game, p, "Venomous Brutalizer", Zone::Hand);
        cast(&mut game, source, None);
        passes(&mut game);
        passes(&mut game);
        assert_eq!(game.object_view(source).toxic, 3);
        if pays {
            reject(
                &mut game,
                Action::PayResolutionMana {
                    payment: [2, 0, 0, 0, 0, 0],
                },
            );
            act(
                &mut game,
                Action::PayResolutionMana {
                    payment: [1, 0, 0, 0, 1, 0],
                },
            );
            settle_combat_proliferation(&mut game, p);
        } else {
            act(&mut game, Action::DeclineResolutionMana);
            assert!(game.observe(p).proliferate_choice.is_none());
        }
        assert_eq!(poison(&game, p.other()), 1 + u64::from(pays));
    }
}

#[test]
fn one_green_toxic_creatures_spawning_creates_toxic_beasts_and_flashes_back_at_three() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Viral Spawning", Zone::Hand);
    game.state.players[p.other().index()].poison_counters = 2;
    cast(&mut game, source, None);
    settle(&mut game);
    let flash = Action::AnnounceFlashback { card: source };
    reject(&mut game, flash.clone());
    game.state.players[p.other().index()].poison_counters = 3;
    act(&mut game, flash);
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Flashback
    );
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    let tokens: Vec<_> = game
        .observe(p)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(
            (token.power, token.toughness, token.colors, token.toxic),
            (3, 3, 16, 1)
        );
        assert!(token.has_subtype("Beast") && token.has_subtype("Phyrexian"));
    }
}

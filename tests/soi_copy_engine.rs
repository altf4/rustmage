//! Copy replacement exceptions and heterogeneous token-copy creation.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const ENTER_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter::CREATURE],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithXCounters(CounterKind::PlusOne),
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn optional_copy_attaches_only_its_own_declared_x_to_the_copied_entrant() {
    let spell = Card::from_name("Mockingbird").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &ENTER_COPY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let model = put(&mut game, p.other(), "Walking Ballista", Zone::Battlefield);
    game.add_counter(model, CounterKind::PlusOne, 2);
    let incoming = spawn(&mut game, p, spell, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: incoming });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    pass_pair(&mut game);

    let before = game.snapshot();
    let choice = Action::ChooseEntryCopy {
        object: Some(game.object_ref(model)),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, game.revision(), index).unwrap();
    act(&mut game, choice);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.counter_count(incoming, CounterKind::PlusOne), 3);
    assert_eq!(
        game.object_view(incoming).card,
        game.object_view(model).card
    );
    assert_eq!(game.object_mana_value(incoming), 0);
    assert_eq!(game.counter_count(model, CounterKind::PlusOne), 2);

    game.restore(&before).unwrap();
    act(&mut game, Action::ChooseEntryCopy { object: None });
    assert_eq!(game.object_view(incoming).zone, Zone::Graveyard);
}

#[test]
fn the_x_bonus_applies_before_counter_replacements_and_only_to_the_final_copy() {
    let spell = Card::from_name("Mockingbird").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &ENTER_COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p.other(), "Visage Bandit", Zone::Battlefield);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, p, "Doubling Season", Zone::Battlefield);
    let incoming = spawn(&mut game, p, spell, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: incoming });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    let object = Some(game.object_ref(first));
    act(&mut game, Action::ChooseEntryCopy { object });

    let mut original = game.clone();
    act(&mut original, Action::ChooseEntryCopy { object: None });
    assert_eq!(original.counter_count(incoming, CounterKind::PlusOne), 4);
    let object = Some(game.object_ref(second));
    act(&mut game, Action::ChooseEntryCopy { object });
    assert_eq!(game.object_view(incoming).card, Card::GrizzlyBears);
    assert_eq!(game.counter_count(incoming, CounterKind::PlusOne), 0);
}

const TOKEN_COPIES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::CopyControlledTokens]),
    ..CardRules::EMPTY
};

#[test]
fn controlled_token_copies_freeze_one_heterogeneous_creation_event() {
    const CLUE: Card = Card::from_catalogue_id(5296);
    let _rules = fixture_rules::activate(&[(Card::Shock, &TOKEN_COPIES)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.create_tokens(p, CLUE, 1, true);
    game.create_tokens(p, Card::DrakeToken, 1, true);
    game.create_tokens(p.other(), CLUE, 1, false);
    let originals: Vec<_> = game.controlled_token_ids(p).collect();
    game.add_counter(originals[1], CounterKind::PlusOne, 3);
    let double = put(&mut game, p, "Anointed Procession", Zone::Battlefield);
    let add = put(&mut game, p, "Quina, Qu Gourmet", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let pending = game.observe(p).replacement_choice.unwrap();
    assert_eq!(pending.tokens.len(), 2);
    assert_eq!(pending.copy_recipes.len(), 2);
    assert!(pending.copy_recipes.iter().all(Option::is_some));
    assert!(
        pending
            .tokens
            .iter()
            .all(|group| group.amount == 1 && !group.tapped)
    );
    assert_eq!(game.controlled_token_ids(p).count(), 2);
    let before = game.snapshot();
    for (first, extra) in [(double, 1), (add, 2)] {
        game.restore(&before).unwrap();
        choose(
            &mut game,
            |a| matches!(a, Action::ChooseReplacement { source, .. } if source.card == first),
        );
        settle(&mut game);
        let copies: Vec<_> = game
            .controlled_token_ids(p)
            .filter(|id| !originals.contains(id))
            .map(|id| game.object_view(id))
            .collect();
        assert_eq!(copies.len(), 4 + extra);
        assert!(copies.iter().all(|o| !o.tapped && !o.counters.has_any()));
        for card in [CLUE, Card::DrakeToken] {
            assert_eq!(copies.iter().filter(|o| o.card == card).count(), 2);
        }
        assert_eq!(game.controlled_token_ids(p.other()).count(), 1);
        assert!(!game.state.players[p.index()].turn_facts.investigated);
    }
}
